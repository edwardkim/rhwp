//! 고정형·관계형 회귀. 발췌 뒤 구역 수·쪽수와 남은 셀의 원본 스트림 복원을 확인한다.
//! 주석 갱신 2026-12-22T09:49:22+09:00. 직전 파일 커밋 2026-12-20T04:08:35+09:00 eef3979b1d18f9699ce7ef673b9b544c2654a7dc.
//! 시각 측정 비해당. 저장 형식과 원본 복원 상태를 검사하며 절대 좌표를 판정하지 않는다.
//! 기존 발췌 근거는 mydocs/pr/assets/issues-oldest-batch07-20261220/issues/8342.md에 있다.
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
    use rhwp::model::{document::Section, paragraph::Paragraph};

    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let mut doc = core.document().clone();
    for i in 1..count {
        let mut paragraph = Paragraph::new_empty();
        paragraph.insert_text_at(0, if i + 1 == count { "끝" } else { "중간" });
        doc.sections.push(Section {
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
