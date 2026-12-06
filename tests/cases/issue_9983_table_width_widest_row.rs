//! 표를 고치면 표 폭은 가장 넓은 행의 칸 폭 합이 된다.
//!
//! 표 폭을 다시 셀 때 열마다 가장 넓은 칸을 더했다. 행마다 열 경계가 다른 표에서는 이 합이
//! 어느 행보다도 넓거나 좁아, 표 붙이기나 행 하나 지우기만으로 표 상자 폭이 바뀌었다.
//! 저장소 `samples/`의 한/글 문서에서 행마다 폭이 다른 표 243개 중 239개는 저장된 폭이
//! 가장 넓은 행의 칸 폭 합과 같고, 열별 최댓값 합과만 같은 표는 없다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::Table;

/// 행마다 그 행을 덮는 칸의 폭 합.
fn row_widths(t: &Table) -> Vec<u32> {
    (0..t.row_count)
        .map(|r| {
            t.cells
                .iter()
                .filter(|c| c.row <= r && r < c.row + c.row_span.max(1))
                .map(|c| c.width)
                .sum()
        })
        .collect()
}

fn table(core: &DocumentCore, para: usize, ctrl: usize) -> &Table {
    match &core.document().sections[0].paragraphs[para].controls[ctrl] {
        Control::Table(t) => t,
        other => panic!("표가 아님: {other:?}"),
    }
}

fn reopened(core: &DocumentCore) -> [(&'static str, DocumentCore); 3] {
    [
        (
            "export_hwp_with_adapter_snapshot",
            DocumentCore::from_bytes(&core.export_hwp_with_adapter_snapshot().unwrap()).unwrap(),
        ),
        (
            "export_hwp_native",
            DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap(),
        ),
        (
            "export_hwpx_native",
            DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap(),
        ),
    ]
}

#[test]
fn merging_tables_with_different_column_bounds_keeps_the_wider_width() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "가").unwrap();
    core.split_paragraph_native(0, 0, 1, None).unwrap();
    core.split_paragraph_native(0, 1, 0, None).unwrap();
    core.create_table_ex_native(0, 0, 1, 1, 2, false, None, None)
        .unwrap();
    core.create_table_ex_native(0, 2, 0, 1, 2, false, None, None)
        .unwrap();
    let tables: Vec<(usize, usize)> = core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .flat_map(|(p, para)| {
            para.controls
                .iter()
                .enumerate()
                .filter(|(_, c)| matches!(c, Control::Table(_)))
                .map(move |(c, _)| (p, c))
        })
        .collect();
    assert_eq!(tables.len(), 2, "표 둘");
    let (front, back) = (tables[0], tables[1]);
    core.set_table_column_widths_native(0, back.0, back.1, vec![12000, 4000])
        .unwrap();
    core.set_table_column_widths_native(0, front.0, front.1, vec![9000, 9000])
        .unwrap();
    core.merge_table_with_next_native(0, front.0, front.1)
        .unwrap();

    let t = table(&core, front.0, front.1);
    assert_eq!(row_widths(t), [18000, 16000]);
    assert_eq!(t.common.width, 18000, "두 표 중 넓은 쪽");
    for (path, doc) in reopened(&core) {
        let t = table(&doc, front.0, front.1);
        assert_eq!(
            (t.common.width, row_widths(t)),
            (18000, vec![18000, 16000]),
            "{path}"
        );
    }
}

#[test]
fn deleting_a_row_keeps_the_width_of_a_table_with_different_column_bounds() {
    let bytes = std::fs::read("samples/76076_regulatory_analysis.hwp").unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    // 열별 최댓값 합이 저장된 폭과 다르고, 마지막 행 말고도 가장 넓은 행이 있는 표.
    let (para, ctrl, width) = core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find_map(|(p, para)| {
            para.controls
                .iter()
                .enumerate()
                .find_map(|(c, control)| match control {
                    Control::Table(t)
                        if t.row_count >= 2
                            && t.base_grid_column_widths().iter().sum::<u32>()
                                != t.common.width
                            && row_widths(t)[..t.row_count as usize - 1].iter().max()
                                == Some(&t.common.width) =>
                    {
                        Some((p, c, t.common.width))
                    }
                    _ => None,
                })
        })
        .expect("행마다 열 경계가 다른 표");
    let before = row_widths(table(&core, para, ctrl));
    let last = before.len() as u16 - 1;

    core.delete_table_row_native(0, para, ctrl, last).unwrap();

    let t = table(&core, para, ctrl);
    assert_eq!(
        row_widths(t),
        before[..last as usize],
        "남은 행의 칸 폭은 그대로"
    );
    assert_eq!(t.common.width, width, "표 폭도 그대로");
}
