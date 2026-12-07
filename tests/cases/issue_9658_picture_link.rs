//! 관계형: 링크 해제 전후의 문자 범위, 이웃 링크와 그림 원본을 대조한다.
//! 주석 갱신: 2026-12-01T03:27:08+09:00.
//! 2026-12-01 검증: 합성 HWP·HWPX의 본문과 표 셀을 Native·WASM에서 재열기했다.
//! 삽입 위치·그림 바이트·링크 범위 보존을 검사하는 편집 API 회귀로, 독립 페이지 시각 측정은 해당하지 않는다.
//! 근거: https://github.com/edwardkim/rhwp/issues/9658 및 이 파일의 합성 입력.

use rhwp::document_core::hyperlink::HyperlinkTarget;
use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;

const TEXT: &str = "AA Link Between Keep Tail";
const ADDRESS: &str = "https://example.org/keep";
const PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 4, 0,
    0, 0, 181, 28, 12, 2, 0, 0, 0, 11, 73, 68, 65, 84, 120, 218, 99, 252, 255, 31, 0, 3, 3, 2, 0,
    239, 191, 151, 217, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

fn target_paragraph<'a>(core: &'a DocumentCore, target: &HyperlinkTarget) -> &'a Paragraph {
    let paragraph = &core.document().sections[target.section].paragraphs[target.para];
    if let Some(&(control, cell, paragraph_in_cell)) = target.cell_path.last() {
        let Control::Table(table) = &paragraph.controls[control] else {
            panic!("missing test table");
        };
        &table.cells[cell].paragraphs[paragraph_in_cell]
    } else {
        paragraph
    }
}

fn picture_position(core: &DocumentCore, target: &HyperlinkTarget) -> usize {
    let paragraph = target_paragraph(core, target);
    assert_eq!(paragraph.text, TEXT);
    let pictures: Vec<_> = paragraph
        .controls
        .iter()
        .enumerate()
        .filter_map(|(index, control)| matches!(control, Control::Picture(_)).then_some(index))
        .collect();
    assert_eq!(pictures.len(), 1);
    let index = pictures[0];
    assert_eq!(
        core.get_control_image_data_native(target.section, target.para, &target.cell_path, index)
            .unwrap(),
        PNG
    );
    paragraph.control_text_positions()[index]
}

fn assert_surviving_link(core: &DocumentCore, target: &HyperlinkTarget, removed: usize) {
    let links = core.hyperlinks_native(target).unwrap();
    assert_eq!(links.len(), 1);
    let link = &links[0];
    if removed == 0 {
        assert_eq!(
            (link.start, link.end, link.text.as_str(), link.uri.as_str()),
            (16, 20, "Keep", ADDRESS)
        );
    } else {
        assert_eq!((link.start, link.end, link.text.as_str()), (3, 7, "Link"));
        assert_eq!(link.bookmark.as_deref(), Some("target"));
    }
}

fn check_remove(in_cell: bool, hwpx: bool, anchor: usize, removed: usize) {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "Destination").unwrap();
    core.add_bookmark_native(0, 0, 0, "target").unwrap();
    core.insert_paragraph_native(0, 1).unwrap();
    let mut target = HyperlinkTarget::body(0, 1);
    if in_cell {
        core.create_table_native(0, 1, 0, 1, 1).unwrap();
        let (para, control) = core.document().sections[0]
            .paragraphs
            .iter()
            .enumerate()
            .find_map(|(para, paragraph)| {
                paragraph
                    .controls
                    .iter()
                    .position(|control| matches!(control, Control::Table(_)))
                    .map(|control| (para, control))
            })
            .unwrap();
        target.para = para;
        target.cell_path.push((control, 0, 0));
        core.insert_text_in_cell_native(0, target.para, control, 0, 0, 0, TEXT)
            .unwrap();
    } else {
        core.insert_text_native(0, target.para, 0, TEXT).unwrap();
    }
    core.insert_bookmark_hyperlink_native(&target, 3, 7, "target")
        .unwrap();
    core.insert_hyperlink_native(&target, 16, 20, ADDRESS)
        .unwrap();
    if in_cell {
        core.insert_picture_in_cell_native(
            0,
            target.para,
            anchor,
            &target.cell_path,
            PNG,
            3000,
            3000,
            1,
            1,
            "png",
            "sample",
            None,
            None,
        )
        .unwrap();
    } else {
        core.insert_picture_native(
            0,
            target.para,
            anchor,
            &[],
            PNG,
            3000,
            3000,
            1,
            1,
            "png",
            "sample",
            None,
            None,
        )
        .unwrap();
    }
    let input = if hwpx {
        core.export_hwpx_native()
    } else {
        core.export_hwp_with_adapter_snapshot()
    }
    .unwrap();
    let mut reopened = DocumentCore::from_bytes(&input).unwrap();
    let position = picture_position(&reopened, &target);
    let links = reopened.hyperlinks_native(&target).unwrap();
    assert_eq!(links.len(), 2);
    assert_eq!(
        links
            .iter()
            .map(|link| (link.start, link.end))
            .collect::<Vec<_>>(),
        [(3, 7), (16, 20)]
    );
    assert_eq!(position, anchor);
    reopened
        .remove_hyperlink_native(&target, links[removed].field_id)
        .expect("remove the selected hyperlink");
    assert_surviving_link(&reopened, &target, removed);
    assert_eq!(picture_position(&reopened, &target), position);
    for bytes in [
        reopened.export_hwp_with_adapter_snapshot().unwrap(),
        reopened.export_hwpx_native().unwrap(),
    ] {
        let output = DocumentCore::from_bytes(&bytes).unwrap();
        assert_surviving_link(&output, &target, removed);
        assert_eq!(picture_position(&output, &target), position);
    }
}

fn check_all_picture_positions(in_cell: bool, hwpx: bool) {
    for anchor in [1, 10, 23] {
        for removed in [0, 1] {
            check_remove(in_cell, hwpx, anchor, removed);
        }
    }
}

#[test]
fn body_picture_hwp() {
    check_all_picture_positions(false, false);
}
#[test]
fn body_picture_hwpx() {
    check_all_picture_positions(false, true);
}
#[test]
fn cell_picture_hwp() {
    check_all_picture_positions(true, false);
}
#[test]
fn cell_picture_hwpx() {
    check_all_picture_positions(true, true);
}

#[test]
fn refuses_a_picture_inside_the_field_without_changing_document() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, TEXT).unwrap();
    let target = HyperlinkTarget::body(0, 0);
    let id = core
        .insert_hyperlink_native(&target, 0, 4, ADDRESS)
        .unwrap();
    core.insert_picture_native(
        0,
        0,
        2,
        &[],
        PNG,
        3000,
        3000,
        1,
        1,
        "png",
        "sample",
        None,
        None,
    )
    .unwrap();
    assert_eq!(picture_position(&core, &target), 2);
    let links = core.hyperlinks_native(&target).unwrap();
    let before = core.export_hwp_with_adapter_snapshot().unwrap();
    assert!(core.remove_hyperlink_native(&target, id).is_err());
    assert_eq!(core.hyperlinks_native(&target).unwrap(), links);
    assert_eq!(core.export_hwp_with_adapter_snapshot().unwrap(), before);
}
