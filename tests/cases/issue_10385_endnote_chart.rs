//! 관계형. 미주 차트가 공유하던 개체를 분리한 뒤 전체 조판과 편집 경로의 출력을 비교한다.
//! 주석 갱신 2026-12-22T09:07:13+09:00. 기준 chart.rs의 마지막 변경 2026-12-20T12:38:21+09:00 (6bc20edc9a165e441c719f944d68e6a40c3c999f).
//! samples/chart/기타/시가고가저가종가.hwp의 차트를 미주에서도 참조하는 합성 입력이다.
//! 변경 전후의 참조 분리와 편집 결과만 단언하므로 실제 인쇄본 대비 Native·WASM raw는 해당하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    document_core::queries::chart_extract::collect_charts,
    model::{
        control::Control,
        paragraph::{ColumnBreakType, Paragraph},
    },
    DocumentCore,
};

fn chart_shared_with_endnote() -> (DocumentCore, usize) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/chart/기타/시가고가저가종가.hwp");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let mut doc = core.document().clone();
    let charts = collect_charts(&doc);
    assert_eq!(charts.len(), 1);
    let chart = &charts[0];
    assert!(chart.container.is_empty());
    let mut shared = doc.sections[chart.section].paragraphs[chart.paragraph].clone();
    shared.controls = vec![shared.controls[chart.control].clone()];
    let start = doc.sections[0].paragraphs.len();
    for i in 0..80 {
        let mut paragraph = Paragraph::new_empty();
        paragraph.insert_text_at(0, &format!("본문 {i}"));
        if i % 10 == 0 {
            paragraph.column_type = ColumnBreakType::Page;
        }
        doc.sections[0].paragraphs.push(paragraph);
    }
    core.set_document(doc);
    // Place the note beyond a reusable page boundary after the body edit.
    let note_host = start + 34;
    core.insert_endnote_native(0, note_host, 2).unwrap();
    let mut doc = core.document().clone();
    let Control::Endnote(note) = &mut doc.sections[0].paragraphs[note_host].controls[0] else {
        panic!("미주가 필요하다");
    };
    note.paragraphs.push(shared);
    core.set_document(doc);
    let charts = collect_charts(core.document());
    assert_eq!(charts.len(), 2);
    assert_eq!(charts[0].nested_copy, charts[1].nested_copy);
    // Exercise the normal session profile before splitting the shared slot.
    core.insert_text_native(0, start + 1, 1, "가").unwrap();
    (core, start + 1)
}

fn change_chart(core: &mut DocumentCore) {
    let read = |index| core.get_chart_data_by_index_native(index).unwrap();
    let body_chart = read(0);
    let mut data: serde_json::Value = serde_json::from_str(&read(1)).unwrap();
    data["series"][0]["values"][0] = "777".into();
    let edits = serde_json::json!({ "series": data["series"] });
    let response = core
        .set_chart_data_by_index_native(1, &edits.to_string())
        .unwrap();
    let result: serde_json::Value = serde_json::from_str(&response).unwrap();
    assert_eq!(result["ok"], true, "{result}");
    let charts = collect_charts(core.document());
    assert_ne!(charts[0].nested_copy, charts[1].nested_copy);
    assert_eq!(core.get_chart_data_by_index_native(0).unwrap(), body_chart);
}

fn check_render(core: &DocumentCore, old: &str) {
    let mut full = DocumentCore::new_empty();
    full.set_document(core.document().clone());
    assert_eq!(core.page_count(), full.page_count());
    let last = full.page_count() - 1;
    let expected = full.render_page_svg_native(last).unwrap();
    assert!(old != expected, "미주의 차트가 바뀌어야 한다");
    assert!(
        core.render_page_svg_native(last).unwrap() == expected,
        "오래된 미주 차트가 남았다"
    );
}

#[test]
fn shared_endnote_chart_updates_before_and_after_body_reflow() {
    let (mut core, paragraph) = chart_shared_with_endnote();
    let old = core.render_page_svg_native(core.page_count() - 1).unwrap();
    change_chart(&mut core);
    check_render(&core, &old);
    core.insert_text_native(0, paragraph, 2, "나").unwrap();
    check_render(&core, &old);
}

#[test]
fn shared_endnote_chart_refreshes_in_a_batch_with_body_edits() {
    let (mut core, paragraph) = chart_shared_with_endnote();
    let old = core.render_page_svg_native(core.page_count() - 1).unwrap();
    core.begin_batch_native().unwrap();
    core.insert_text_native(0, paragraph, 2, "나").unwrap();
    change_chart(&mut core);
    core.end_batch_native().unwrap();
    check_render(&core, &old);
}
