//! 고정형·관계형 회귀: 결합 표의 외곽 폭과 기존 표에서 행만 지웠을 때의 가로 구획을 검증한다.
//! 주석 갱신: 2026-12-07 10:00 KST. 직전 변경: 2026-12-07 08:51:03 KST, 95974ad565.
//! 2026-12-07 한컴 2024 Print 대조, 96 DPI의 2px raw 실루엣 일치율.
//! 결합 표는 1쪽 Native·브라우저 WASM 모두 100.00%였다. 한컴 재저장 폭은 21000 HU다.
//! 76076 행 삭제본은 1쪽 Native 97.81%·WASM 99.19%, 전 82쪽 최저 93.13%·93.19%였다.
//! 편집 소스는 106a5cf192, 증거는 output/pr-review/arcsolver-20261207/pr-9991-width-rule.md에 있다.
//! 결합 시 칸 폭과 행 순서를 보존한다. 행 삭제는 원본 외곽 폭과 남은 칸 폭을 보존한다.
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
fn merging_tables_with_different_column_bounds_uses_the_combined_grid_width() {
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
    assert_eq!(t.common.width, 21000, "한컴 재저장본의 공통 열 폭");
    for (path, doc) in reopened(&core) {
        let t = table(&doc, front.0, front.1);
        assert_eq!(
            (t.common.width, row_widths(t)),
            (21000, vec![18000, 16000]),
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
    for (path, doc) in reopened(&core) {
        let t = table(&doc, para, ctrl);
        assert_eq!(t.common.width, width, "{path}: 표 외곽 폭");
        assert_eq!(row_widths(t), before[..last as usize], "{path}: 남은 칸 폭");
    }
}
