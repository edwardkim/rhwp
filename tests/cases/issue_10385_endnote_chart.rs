//! 관계형. 본문과 공유한 미주 차트를 바꾼 뒤 전체 조판과 편집 경로의 출력을 비교한다.
//! 주석 갱신 2026-12-28T15:14:36+09:00. 직전 파일 변경 2026-12-27T13:36:22+09:00 12c09cbe10a0da7b5b2ca8ddae2e399400c66a35.
//! 2026-12-28 KST 한컴 Print 대조. 96 dpi, 반경 2px, 실루엣 raw. 측정 코드 45e187f43f696342dbede032668da884497573fb.
//! 시가고가저가종가.hwp 기반 108-print-edited, 108-print-reflow, 108-print-batch는 각각 9쪽이다.
//! 세 HWPX 모두 미주 차트가 있는 9쪽 Native 99.91348%, fresh WASM 99.89080%.
//! 각 전쪽 최저는 1쪽 Native 99.46663%, fresh WASM 99.79036%다. 2~8쪽은 두 경로 모두 100%.
//! 스크립트 제외 전후 대조와 독립 한컴 2020 인쇄본의 해시 및 전쪽 수치는 pages.tsv, inputs.tsv 참조.
//! https://github.com/seo-rii/rhwp/tree/6a0f4364b7e6c7169deda98aeced7a3e8a4b8ae6/mydocs/pr/assets/issue_536/review-20261228-followup/controls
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
