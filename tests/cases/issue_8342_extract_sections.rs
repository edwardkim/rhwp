//! 고정형·관계형 검사. 발췌 전후의 구역 수·쪽수와 셀 원본 스트림 복원을 비교한다.
//! 주석 갱신 2026-12-28T15:43:59+09:00. 직전 파일 변경 2026-12-28T15:41:47+09:00 ab1f0123bd92d86b9713f890315de16472ee1456.
//! 2026-12-28 KST, 33779ff74f9의 Native Skia와 CI WASM Canvas2D를 한컴 2020 Print에 대조했다.
//! 96 DPI, 반경 2px의 색상 경계 보정 전 실루엣 일치율이다. 각 행은 HWP와 HWPX 각각의 결과다.
//! - 111-a4-s2 전체 2쪽. 1·2쪽과 최저 Native 100.00%, WASM 100.00%.
//! - 111-a4-s3 전체 3쪽. 1~3쪽과 최저 Native 100.00%, WASM 100.00%.
//! - 111-a4-s2-page2 전체 1쪽. 1쪽과 최저 Native 100.00%, WASM 100.00%.
//! - 111-a4-s3-cut 전체 1쪽. 1쪽과 최저 Native 100.00%, WASM 100.00%.
//!
//! HWP 인쇄는 scripts_disabled로 기록된 보조 대조다. 전처리 없는 HWPX 인쇄본과 쪽별 PNG 해시가 같다.
//! [합성 입력, 인쇄본, 해시, 전쪽 TSV와 셀 판독](https://github.com/seo-rii/rhwp/tree/ef0124bd0dd0d90aa2f1a1f52d747e941e408837/mydocs/pr/assets/issue_536/review-20261228-followup/extract)
//! 기존 CLI 실문서 발췌 근거는 mydocs/pr/assets/issues-oldest-batch07-20261220/issues/8342.md에 있다.
#![cfg(not(target_arch = "wasm32"))]
use rhwp::DocumentCore;
use std::{path::Path, process::Command};

#[test]
fn extract_page_three_preserves_hwpx_and_drops_unselected_sections() {
    let input = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue2083_hide_fill_page.hwpx");
    let extracted =
        std::env::temp_dir().join(format!("rhwp-8342-{}-page3.hwpx", std::process::id()));
    let result = Command::new(env!("CARGO_BIN_EXE_rhwp"))
        .arg("extract-pages")
        .arg(input)
        .arg(&extracted)
        .args(["--from", "3", "--to", "3", "--json"])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["sectionsBefore"], 3);
    assert_eq!(report["sectionsAfter"], 1);
    assert_eq!(report["pagesAfter"], 1);
    assert_eq!(report["outputFormat"], "hwpx");
    let bytes = std::fs::read(&extracted).unwrap();
    std::fs::remove_file(&extracted).unwrap();
    assert_eq!(
        rhwp::parser::detect_format(&bytes),
        rhwp::parser::FileFormat::Hwpx
    );
    let reopened = DocumentCore::from_bytes(&bytes).unwrap();
    assert_eq!(reopened.document().sections.len(), 1);
    assert_eq!(reopened.page_count(), 1);
}

fn hwp_with_table_in_last_section(count: usize) -> DocumentCore {
    use rhwp::model::{control::Control, document::Section, paragraph::Paragraph};

    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let mut doc = core.document().clone();
    for i in 1..count {
        let mut paragraph = Paragraph::new_empty();
        paragraph.insert_text_at(0, if i + 1 == count { "끝" } else { "중간" });
        // Section::default()의 용지는 0×0이다. 빈 문서의 A4 정의를
        // 구역과 첫 문단의 구역 설정에 함께 넣어 HWP로 저장한다.
        let section_def = doc.sections[0].section_def.clone();
        paragraph
            .controls
            .push(Control::SectionDef(Box::new(section_def.clone())));
        doc.sections.push(Section {
            section_def,
            paragraphs: vec![paragraph],
            ..Section::default()
        });
    }
    core.set_document(doc);
    core.create_table_native(count - 1, 0, 1, 1, 1).unwrap();
    core.insert_text_in_cell_native(count - 1, 1, 0, 0, 0, 0, "나")
        .unwrap();

    let loaded = DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap();
    assert_eq!(loaded.page_count(), count as u32);
    for section in &loaded.document().sections {
        let page = &section.section_def.page_def;
        assert_eq!((page.width, page.height), (59_528, 84_186));
    }
    loaded
}

fn edit_cell(core: &mut DocumentCore, section: usize) {
    core.insert_text_in_cell_native(section, 1, 0, 0, 0, 1, "가")
        .unwrap();
    assert!(core.document().sections[section].raw_stream.is_none());
    assert!(core.document().layout_profile().session_edited());
}

fn undo_cell_edit(core: &mut DocumentCore, section: usize, source: &[u8]) {
    core.delete_text_in_cell_native(section, 1, 0, 0, 0, 1, 1)
        .unwrap();
    assert!(core.document().sections[section].raw_stream.as_deref() == Some(source));
}

#[test]
fn extracted_cell_restores_its_own_source_across_snapshots() {
    let mut core = hwp_with_table_in_last_section(2);
    let source = core.document().sections[1].raw_stream.clone().unwrap();
    let before = core.save_snapshot_native();
    core.extract_page_range(2, 2).unwrap();
    assert_eq!(core.document().sections.len(), 1);
    let after = core.save_snapshot_native();

    for (snapshot, section) in [(None, 0), (Some(before), 1), (Some(after), 0)] {
        if let Some(id) = snapshot {
            core.restore_snapshot_native(id).unwrap();
        }
        assert!(!core.document().layout_profile().session_edited());
        edit_cell(&mut core, section);
        undo_cell_edit(&mut core, section, &source);
        assert!(!core.document().layout_profile().session_edited());
    }
}

#[test]
fn repeated_extraction_keeps_the_source_saved_before_the_first_cut() {
    let mut core = hwp_with_table_in_last_section(3);
    let source = core.document().sections[2].raw_stream.clone().unwrap();
    edit_cell(&mut core, 2);
    core.extract_page_range(2, 3).unwrap();
    core.extract_page_range(2, 2).unwrap();
    assert_eq!(core.document().sections.len(), 1);
    undo_cell_edit(&mut core, 0, &source);
    assert!(!core.document().layout_profile().session_edited());
}

#[test]
fn splitting_and_removing_a_section_preserves_the_following_cells_source() {
    let mut core = hwp_with_table_in_last_section(2);
    let source = core.document().sections[1].raw_stream.clone().unwrap();
    core.split_section_native(0, 0, 0).unwrap();
    assert_eq!(core.document().sections.len(), 3);
    let split = core.save_snapshot_native();
    edit_cell(&mut core, 2);
    undo_cell_edit(&mut core, 2, &source);

    // 합쳐서 앞 구역의 내용이 달라져도 뒤 구역은 자신의 원본을 되찾아야 한다.
    core.merge_section_native(1).unwrap();
    assert_eq!(core.document().sections.len(), 2);
    edit_cell(&mut core, 1);
    undo_cell_edit(&mut core, 1, &source);
    assert!(core.document().sections[0].raw_stream.is_none());

    core.restore_snapshot_native(split).unwrap();
    // 첫 구역만 버리면 원본이 없는 구역과 원본이 있는 구역이 차례로 남는다.
    core.extract_page_range(2, 3).unwrap();
    assert_eq!(core.document().sections.len(), 2);
    edit_cell(&mut core, 1);
    undo_cell_edit(&mut core, 1, &source);
}

#[test]
fn equally_sized_extractions_restore_different_original_sections() {
    let mut core = hwp_with_table_in_last_section(3);
    let source = core.document().sections[2].raw_stream.clone().unwrap();
    let all = core.save_snapshot_native();
    core.extract_page_range(2, 3).unwrap();
    let last_two = core.save_snapshot_native();

    core.restore_snapshot_native(all).unwrap();
    core.extract_page_range(1, 2).unwrap();
    assert_eq!(core.document().sections.len(), 2);
    core.restore_snapshot_native(last_two).unwrap();
    assert_eq!(core.document().sections.len(), 2);
    edit_cell(&mut core, 1);
    undo_cell_edit(&mut core, 1, &source);
}
