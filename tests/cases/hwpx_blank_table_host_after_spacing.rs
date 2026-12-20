//! 검사 유형: 관계형(표와 빈 문단의 쪽 소속, 순서, 뒤 간격을 바꾼 대조군의 기준선 일치).
//! 주석 갱신: 2026-12-09T04:42:56+09:00.
//! 2026-12-09 한컴 2024 Hancom PDF Print, 96 DPI 2px raw 실루엣, 코드 43e1de9f85.
//! 1쪽 Native 100.00% / fresh WASM 99.99%. 전체 3쪽 최저 100.00% / 99.99%.
//! 근거: mydocs/pr/assets/integration_20261209_edit_sample10/pr10101/{native,wasm}/candidate.tsv 및 cause.md.

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const INPUT: &[u8] = include_bytes!("../../samples/issue3460/svg_picture_repro.hwpx");
const TABLE_HOST: usize = 7;
const FIRST_BLANK: usize = 8;
const COMPANY_HEADING: usize = 20;

fn page_with_after_spacing(after: i32) -> (f64, f64, f64) {
    let mut core = DocumentCore::from_bytes(INPUT).expect("공개 HWPX 원본");
    core.set_hangul2024_compat(true);
    let mut doc = core.document().clone();
    let paras = &mut doc.sections[0].paragraphs;
    let host = &mut paras[TABLE_HOST];
    assert!(matches!(host.controls.as_slice(), [Control::Table(_)]));
    assert!(
        host.text.is_empty()
            && host.line_segs.iter().all(|line| line.tag
                & rhwp::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY
                != 0)
    );
    let mut style = doc.doc_info.para_shapes[host.para_shape_id as usize].clone();
    style.spacing_after = after;
    host.para_shape_id = u16::try_from(doc.doc_info.para_shapes.len()).unwrap();
    doc.doc_info.para_shapes.push(style);
    assert!(paras[FIRST_BLANK].text.is_empty() && paras[FIRST_BLANK].controls.is_empty());
    assert_eq!(paras[COMPANY_HEADING].text.trim(), "수행업체");
    core.set_document(doc);

    let page = core.build_page_render_tree(0).expect("물리 1쪽");
    let mut pending: Vec<&RenderNode> = vec![&page.root];
    let mut table_bottom = Vec::new();
    let mut first_blank = Vec::new();
    let mut heading = String::new();
    let mut baseline = None;
    while let Some(node) = pending.pop() {
        match &node.node_type {
            RenderNodeType::Table(table)
                if table.para_index == Some(TABLE_HOST) && table.cell_context.is_none() =>
            {
                table_bottom.push(node.bbox.y + node.bbox.height);
            }
            RenderNodeType::TextLine(line) if line.para_index == Some(FIRST_BLANK) => {
                first_blank.push(node.bbox.y);
            }
            RenderNodeType::TextRun(run)
                if run.para_index == Some(COMPANY_HEADING) && run.cell_context.is_none() =>
            {
                heading.push_str(&run.text);
                baseline.get_or_insert(node.bbox.y + run.baseline);
            }
            _ => {}
        }
        pending.extend(node.children.iter().rev());
    }
    assert_eq!(table_bottom.len(), 1, "1쪽 표 누락·중복");
    assert_eq!(first_blank.len(), 1, "표 뒤 첫 빈 줄 누락·중복");
    assert_eq!(heading.trim(), "수행업체");
    let baseline = baseline.expect("표지의 수행업체 기준선");
    assert!(table_bottom[0] <= first_blank[0] && first_blank[0] < baseline);
    (table_bottom[0], first_blank[0], baseline)
}

// 두 뒤 간격에서 한컴 2024 HWP 재저장본의 후속 두 줄 vpos가 같다.
#[test]
fn computed_hwpx_float_does_not_add_after_spacing_before_blank_successor() {
    // HWPX 문단 모양의 간격 필드는 조판 HWPUNIT의 두 배를 보관한다.
    assert_eq!(page_with_after_spacing(0), page_with_after_spacing(2_000));
}
