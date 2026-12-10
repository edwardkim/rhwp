//! 관계형·고정형. 부분 조판의 내용·소유·최종 화면과 명시적인 쪽 나누기로 만든 99→100쪽의 총 쪽수 필드를 검사한다.
//! 주석 갱신 2026-12-10 21:38 KST. #10041 착수 전 이 파일의 직전 커밋은 2026-08-11 00:13:27 KST의 4fc09df90708이다.
//! 2026-12-10에 96 DPI에서 독립 한컴 Print와 Native Skia·최적화 브라우저 WASM의 2px 내용 실루엣을 전쪽 측정했다.
//! 각 원본의 전체 쪽수와 전쪽 최저 일치율은 아래 순서에서 Native/WASM으로 표기한다.
//! 383쪽 행정업무운영 편람 99.97/99.96%, HWP3에서 변환한 11쪽 그림 문서 97.90/97.89%.
//! 115쪽 중첩 표 HWP 98.85/98.81%, 115쪽 중첩 표 HWPX 98.85/98.81%.
//! 구역 머리말 4쪽 99.97/99.78%, 독일 법령 각주 11쪽 98.74/98.70%.
//! 표 각주 2쪽 97.35/97.31%, 강제 이월 각주 필드 3쪽 100.00/100.00%.
//! 끝주와 필드 원본 3쪽 100.00/100.00%.
//! 독립 PDF·쪽별 수치·PNG 해시·확대 비교는 mydocs/report/assets/issue10041/README.md에 기록했다.
//! 편집·재개는 동기 조판과의 쪽별 관계를 검사한다. 합성 99→100쪽과 암호·배포 문서의 표준 편집기 경로는 API 계약이다.
//!
//! Issue #2424 Stage A local-only pagination subphase probe.
//!
//! `RHWP_2424_PROFILE=1`과 함께 실행하면 원본 형식별 cell-flow boundary의
//! explicit full pagination 내부 timer를 stderr에 출력한다. timing assertion은 두지 않는다.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const FIXTURES: [(&str, &str); 2] = [
    ("hwp", "samples/issue1949_giant_cell_nested_tables_perf.hwp"),
    (
        "hwpx",
        "samples/issue1949_giant_cell_nested_tables_perf.hwpx",
    ),
];

/// 한컴 2020 adapter-save oracle의 원본 형식별 fifth-line 전환점이다.
fn flow_boundary_insert_count(format: &str) -> usize {
    match format {
        "hwp" => 56,
        "hwpx" => 61,
        other => panic!("unknown #2424 fixture format: {other}"),
    }
}

#[test]
#[ignore = "local performance diagnostic; run explicitly with RHWP_2424_PROFILE=1"]
fn issue_2424_profile_boundary_full_pagination_subphases() {
    let repeats = std::env::var("RHWP_2424_REPEATS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(1)
        .clamp(1, 20);

    for run in 1..=repeats {
        for (format, relative) in FIXTURES {
            eprintln!("RHWP_2424_CASE run={run} format={format}");
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
            let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {relative}: {error}"));
            let mut doc = HwpDocument::from_bytes(&bytes)
                .unwrap_or_else(|error| panic!("load {relative}: {error}"));
            assert_eq!(doc.page_count(), 115, "{format}: initial page count");

            let flow_boundary = flow_boundary_insert_count(format);
            for inserted in 0..flow_boundary {
                let raw = doc
                    .insert_text_in_cell_native_deferred_pagination(
                        0,
                        0,
                        2,
                        2,
                        5,
                        130 + inserted,
                        "1",
                    )
                    .expect("sequential deferred cell insert");
                let result: Value = serde_json::from_str(&raw).expect("cell edit result JSON");
                assert_eq!(
                    result["cellFlowChanged"].as_bool(),
                    Some(inserted + 1 == flow_boundary),
                    "{format}: input {} flow signal",
                    inserted + 1,
                );
            }

            doc.flush_deferred_pagination()
                .expect("explicit full pagination flush");
            assert_eq!(doc.page_count(), 115, "{format}: flushed page count");
        }
    }
}

#[test]
#[ignore = "local resumable latency diagnostic; run explicitly"]
fn issue_2424_profile_resumable_fragment_steps() {
    for (format, relative) in FIXTURES {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
        let bytes = fs::read(&path).unwrap_or_else(|error| panic!("read {relative}: {error}"));
        let mut doc = HwpDocument::from_bytes(&bytes)
            .unwrap_or_else(|error| panic!("load {relative}: {error}"));
        for inserted in 0..flow_boundary_insert_count(format) {
            doc.insert_text_in_cell_native_deferred_pagination(0, 0, 2, 2, 5, 130 + inserted, "1")
                .expect("sequential deferred cell insert");
        }

        let begin_started = Instant::now();
        let begin: Value = serde_json::from_str(
            &doc.begin_deferred_pagination(1)
                .expect("begin resumable pagination"),
        )
        .expect("begin result json");
        let begin_elapsed = begin_started.elapsed();
        assert_eq!(begin["status"], "pending", "{format}: begin status");

        let mut step_durations = Vec::new();
        let total_started = Instant::now();
        loop {
            let step_started = Instant::now();
            let step: Value = serde_json::from_str(
                &doc.step_deferred_pagination(1)
                    .expect("step resumable pagination"),
            )
            .expect("step result json");
            step_durations.push(step_started.elapsed());
            match step["status"].as_str() {
                Some("pending") => {}
                Some("complete") => break,
                other => panic!("{format}: unexpected step status {other:?}: {step}"),
            }
        }
        let total_elapsed = total_started.elapsed();
        step_durations.sort_unstable();
        let percentile = |numerator: usize, denominator: usize| -> Duration {
            let index = step_durations
                .len()
                .saturating_sub(1)
                .saturating_mul(numerator)
                / denominator;
            step_durations[index]
        };
        eprintln!(
            "RHWP_2424_RESUMABLE_PROFILE format={format} begin_ms={:.3} steps={} total_ms={:.3} p50_ms={:.3} p95_ms={:.3} max_ms={:.3}",
            begin_elapsed.as_secs_f64() * 1000.0,
            step_durations.len(),
            total_elapsed.as_secs_f64() * 1000.0,
            percentile(50, 100).as_secs_f64() * 1000.0,
            percentile(95, 100).as_secs_f64() * 1000.0,
            step_durations
                .last()
                .copied()
                .unwrap_or_default()
                .as_secs_f64()
                * 1000.0,
        );
        assert_eq!(step_durations.len(), 115, "{format}: fragment step count");
        assert_eq!(doc.page_count(), 115, "{format}: committed page count");
    }
}

/// A worker can stop before EOF, edit the complete source, save the unpublished
/// tail and later reach the same final pages as the synchronous constructor.
#[test]
fn viewport_layout_resumes_single_section_without_losing_unpublished_source() {
    use rhwp::DocumentCore;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/hwp3-sample14-hwp5.hwpx");
    let bytes = fs::read(path).unwrap();
    let mut sync = DocumentCore::from_bytes(&bytes).unwrap();
    let mut partial = DocumentCore::from_bytes_for_viewport(&bytes, None).unwrap();
    assert_eq!(partial.viewport_progress().ready_pages, 0);
    assert_eq!(partial.viewport_progress().composed_paragraphs, 0);
    let source = &partial.document().sections[0].paragraphs;
    let total = source.len();
    let para = source
        .iter()
        .position(|p| p.text.chars().count() >= 4)
        .unwrap();
    let last = source.last().unwrap().text.clone();
    partial.set_viewport_editing_page(0);
    while partial.viewport_progress().ready_pages == 0 {
        partial.advance_viewport_layout(0, 1);
    }
    assert!(!partial.viewport_progress().complete);
    assert!(partial.viewport_progress().composed_paragraphs < total);
    for document in [&mut partial, &mut sync] {
        document
            .insert_text_native(0, para, 1, "가나다라마바사")
            .unwrap();
        let fragment = document.capture_delete_range_native(0, para, para).unwrap();
        document.delete_text_native(0, para, 1, 1).unwrap();
        document.restore_delete_fragment_native(fragment).unwrap();
    }
    assert!(!partial.viewport_progress().complete);
    for (output, synchronous_output) in [
        (
            partial.export_hwp_native().unwrap(),
            sync.export_hwp_native().unwrap(),
        ),
        (
            partial.export_hwpx_native().unwrap(),
            sync.export_hwpx_native().unwrap(),
        ),
    ] {
        let reopened = DocumentCore::from_bytes(&output).unwrap();
        let expected = DocumentCore::from_bytes(&synchronous_output).unwrap();
        let actual_doc = reopened.document();
        let expected_doc = expected.document();
        assert_eq!(actual_doc.sections.len(), expected_doc.sections.len());
        for (section, reference) in actual_doc.sections.iter().zip(&expected_doc.sections) {
            assert!(
                serde_json::to_value(&section.paragraphs).unwrap()
                    == serde_json::to_value(&reference.paragraphs).unwrap(),
                "reopened text, controls and formatting"
            );
        }
        assert_eq!(
            actual_doc.bin_data_content.len(),
            expected_doc.bin_data_content.len()
        );
        for (asset, reference) in actual_doc
            .bin_data_content
            .iter()
            .zip(&expected_doc.bin_data_content)
        {
            assert_eq!(
                (asset.id, &asset.extension),
                (reference.id, &reference.extension)
            );
            assert!(
                asset.data.load() == reference.data.load(),
                "reopened embedded resource"
            );
        }
        assert_eq!(
            reopened.document().sections[0].paragraphs[para].text,
            sync.document().sections[0].paragraphs[para].text
        );
        assert_eq!(
            reopened.document().sections[0]
                .paragraphs
                .last()
                .unwrap()
                .text,
            last
        );
        assert_eq!(reopened.page_count(), sync.page_count());
    }
    while !partial.viewport_progress().complete {
        partial.advance_viewport_layout(u32::MAX, 3);
    }
    assert_eq!(partial.page_count(), sync.page_count());
    for page in 0..sync.page_count() {
        assert_eq!(
            partial.get_page_info_native(page).unwrap(),
            sync.get_page_info_native(page).unwrap()
        );
        assert_eq!(
            partial.render_page_svg_native(page).unwrap(),
            sync.render_page_svg_native(page).unwrap(),
            "page {}",
            page + 1
        );
    }
}

/// Large tables keep their open fragment in the worker. A paragraph budget of
/// one must not paginate all fragments in that one source paragraph.
#[test]
fn viewport_layout_yields_inside_a_multi_page_table() {
    use rhwp::DocumentCore;
    for (format, relative) in FIXTURES {
        let bytes = fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)).unwrap();
        let sync = DocumentCore::from_bytes(&bytes).unwrap();
        let mut partial = DocumentCore::from_bytes_for_viewport(&bytes, None).unwrap();
        let mut progress = partial.advance_viewport_layout(0, 1);
        while progress.ready_pages == 0 && !progress.complete {
            progress = partial.advance_viewport_layout(0, 1);
        }
        assert!(!progress.complete, "{format}");
        assert_eq!(progress.ready_pages, 1, "{format}");
        assert_eq!(progress.next_paragraph, 0, "{format}: table is still open");
        assert_eq!(
            partial.render_page_svg_native(0).unwrap(),
            sync.render_page_svg_native(0).unwrap(),
            "{format}: first published fragment"
        );
        while !partial.viewport_progress().complete {
            partial.advance_viewport_layout(u32::MAX, 3);
        }
        assert_eq!(
            partial.dump_page_items_json(None),
            sync.dump_page_items_json(None),
            "{format}: all owners and fragment cut ranges"
        );
    }
}

/// An edit in the middle of an ordinary body section must resume a settled
/// prefix and eventually publish the same source owners as a full re-layout.
#[test]
fn viewport_layout_restarts_before_a_late_body_edit() {
    use rhwp::model::paragraph::ColumnBreakType;
    use rhwp::DocumentCore;

    let mut author = DocumentCore::new_empty();
    author.create_blank_document_native().unwrap();
    author.insert_text_native(0, 0, 0, "첫 문단").unwrap();
    author.split_paragraph_native(0, 0, 4, None).unwrap();
    author
        .insert_text_native(0, 1, 0, "가나다라마바사")
        .unwrap();
    let section = &mut author.document_mut().sections[0];
    let text = section.paragraphs[1].clone();
    for index in 2..120 {
        let mut paragraph = text.clone();
        if index % 15 == 0 {
            paragraph.column_type = ColumnBreakType::Page;
        }
        section.paragraphs.push(paragraph);
    }
    let bytes = author.export_hwpx_native().unwrap();
    let mut sync = DocumentCore::from_bytes(&bytes).unwrap();
    let mut partial = DocumentCore::from_bytes_for_viewport(&bytes, None).unwrap();
    partial.set_viewport_editing_page(4);
    while partial.viewport_progress().ready_pages < 6 {
        assert!(!partial.viewport_progress().complete);
        partial.advance_viewport_layout(5, 2);
    }
    for doc in [&mut sync, &mut partial] {
        doc.insert_text_native(0, 65, 1, "한").unwrap();
    }
    let edited = partial.viewport_progress();
    assert!(
        edited.resumed_at > 0 && edited.resumed_at <= 65,
        "{edited:?}"
    );
    assert!(!edited.complete);
    partial.finish_viewport_layout();
    assert_eq!(
        partial.dump_page_items_json(None),
        sync.dump_page_items_json(None)
    );
    assert_eq!(
        partial.render_page_svg_native(4).unwrap(),
        sync.render_page_svg_native(4).unwrap()
    );
}

#[test]
fn viewport_layout_preserves_headers_footnotes_and_source_owners() {
    use rhwp::DocumentCore;
    for name in [
        "samples/pr8040/exam-social-insert-delete.hwp",
        "samples/issue8482/germany_law_ch3_resaved2020.hwp",
        "samples/issue1937/cellnotes_span_N2.hwpx",
        "tests/fixtures/semanticist21_20261022/inline_note_page_fields/footnote-forced-break-field-90.hwpx",
    ] {
        let bytes = fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).unwrap();
        let sync = DocumentCore::from_bytes(&bytes).unwrap();
        let mut partial = DocumentCore::from_bytes_for_viewport(&bytes, None).unwrap();
        while !partial.viewport_progress().complete {
            partial.advance_viewport_layout(u32::MAX, 2);
        }
        assert_eq!(partial.dump_page_items_json(None), sync.dump_page_items_json(None), "{name}: source ownership");
        let all: Vec<Value> = serde_json::from_str(&partial.get_all_page_info_native()).unwrap();
        for page in 0..sync.page_count() {
            let info: Value = serde_json::from_str(&partial.get_page_info_native(page).unwrap()).unwrap();
            assert_eq!(info["pageIndex"], page, "{name}: physical address");
            assert_eq!(all[page as usize], info);

            assert!(partial.render_page_svg_native(page).unwrap() == sync.render_page_svg_native(page).unwrap(), "{name}: physical page {}", page + 1);
        }
    }
}

#[test]
fn viewport_layout_routes_protected_files_to_the_standard_editor() {
    use rhwp::DocumentCore;
    for (name, reason) in [
        ("samples/HWP3-password-123456.hwp", "password"),
        ("samples/HWP5-password-123456.hwpx", "password"),
        ("samples/task1768/distribution_doc.hwpx", "distribution"),
    ] {
        let bytes = fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).unwrap();
        let error = DocumentCore::from_bytes_for_viewport(&bytes, None)
            .err()
            .expect(name);
        assert!(
            error
                .to_string()
                .contains(&format!("VIEWPORT_STANDARD_EDITOR_REQUIRED: {reason}")),
            "{name}: {error}"
        );
    }
}

#[test]
fn viewport_layout_total_field_resolves_when_a_99_page_document_grows() {
    use rhwp::model::control::{AutoNumberType, Control};
    use rhwp::model::paragraph::{ColumnBreakType, Paragraph};
    use rhwp::DocumentCore;
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/semanticist21_20261022/inline_note_page_fields/early-endnote-and-field-90.hwpx");
    let mut author = DocumentCore::from_bytes(&fs::read(fixture).unwrap()).unwrap();
    let field = author.document_mut().sections[0].paragraphs[1]
        .controls
        .iter_mut()
        .find_map(|control| match control {
            Control::AutoNumber(field) if field.number_type == AutoNumberType::Page => Some(field),
            _ => None,
        })
        .unwrap();
    field.number_type = AutoNumberType::TotalPage;
    // A total in an earlier section must stop showing the old number when
    // only the later section changes and background pagination is paused.
    let mut separate = DocumentCore::from_bytes(&author.export_hwpx_native().unwrap()).unwrap();
    let mut later = separate.document().sections[0].clone();
    let mut page = Paragraph::default();
    page.insert_text_at(0, "본문");
    page.column_type = ColumnBreakType::Page;
    later.paragraphs = vec![page; 12];
    separate.document_mut().sections.push(later);
    let separate_bytes = separate.export_hwpx_native().unwrap();
    let mut sync_sections = DocumentCore::from_bytes(&separate_bytes).unwrap();
    let mut lazy_sections = DocumentCore::from_bytes_for_viewport(&separate_bytes, None).unwrap();
    lazy_sections.finish_viewport_layout();
    let before_count = lazy_sections.page_count();
    lazy_sections.set_viewport_editing_page(0);
    for doc in [&mut sync_sections, &mut lazy_sections] {
        doc.insert_page_break_native(1, 0, 1).unwrap();
    }
    assert!(!lazy_sections.viewport_progress().complete);
    assert!(lazy_sections
        .render_page_svg_native(0)
        .unwrap()
        .contains('…'));
    lazy_sections.finish_viewport_layout();
    assert_eq!(lazy_sections.page_count(), before_count + 1);
    assert_eq!(
        lazy_sections.render_page_svg_native(0).unwrap(),
        sync_sections.render_page_svg_native(0).unwrap()
    );
    let initial_count = DocumentCore::from_bytes(&author.export_hwpx_native().unwrap())
        .unwrap()
        .page_count();
    let mut sheet = Paragraph::default();
    sheet.insert_text_at(0, "본문");
    sheet.column_type = ColumnBreakType::Page;
    for _ in initial_count..99 {
        author.document_mut().sections[0]
            .paragraphs
            .push(sheet.clone());
    }
    let bytes = author.export_hwpx_native().unwrap();
    let mut sync = DocumentCore::from_bytes(&bytes).unwrap();
    let mut partial = DocumentCore::from_bytes_for_viewport(&bytes, None).unwrap();
    while partial.viewport_progress().ready_pages == 0 {
        partial.advance_viewport_layout(0, 1);
    }
    assert!(partial.render_page_svg_native(0).unwrap().contains('…'));
    partial.finish_viewport_layout();
    for expected in [99, 100] {
        assert_eq!(sync.page_count(), expected);
        assert_eq!(partial.page_count(), expected);
        assert!(partial.document().sections[0].paragraphs[1]
            .layout_field_values
            .iter()
            .any(|(_, value)| value == &expected.to_string()));
        assert_eq!(
            partial.render_page_svg_native(0).unwrap(),
            sync.render_page_svg_native(0).unwrap()
        );
        if expected == 99 {
            let last = sync.document().sections[0].paragraphs.len() - 1;
            for doc in [&mut sync, &mut partial] {
                doc.insert_page_break_native(0, last, 1).unwrap();
            }
            partial.finish_viewport_layout();
        }
    }
}
