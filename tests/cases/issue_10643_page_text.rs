//! [#10643] 쪽별 접근성 텍스트는 쪽 경계에서 반복·누락 없이 이어져야 한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::native_interaction::NativeTextPosition;
use rhwp::document_core::queries::page_text::PageTextLimits;
use rhwp::native_host::accessibility::{
    NativeAccessibilityLimitation as Limit, NativeAccessibilityNode, NativeAccessibilityRequest,
    NativeAccessibilitySnapshot,
};
use rhwp::native_host::NativeDocumentSession;
use rhwp::DocumentCore;

const FORM: &str = "samples/issue5599_oracle/3191107_leave_request_form.hwpx";

fn blank(text: &str) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    if !text.is_empty() {
        core.insert_text_native(0, 0, 0, text).unwrap();
    }
    core
}

fn form() -> NativeDocumentSession {
    let bytes = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(FORM)).unwrap();
    NativeDocumentSession::from_core(DocumentCore::from_bytes(&bytes).unwrap())
}

fn page(session: &NativeDocumentSession, page: u32) -> NativeAccessibilitySnapshot {
    let request = NativeAccessibilityRequest {
        page: Some(page),
        include_cell_layout: true,
        ..Default::default()
    };
    session.accessibility_snapshot(&request, None).unwrap()
}

fn long_text() -> String {
    (0..600).map(|i| format!("가{i:04}나다라 ")).collect()
}

/// 같은 문단의 쪽 조각은 이전 조각이 끝난 자리에서 시작한다.
fn joined(session: &NativeDocumentSession, address: &NativeTextPosition) -> String {
    let mut text = String::new();
    let mut expected = 0;
    for index in 0..session.document().page_count() {
        for node in page(session, index).nodes {
            let mut start = node.start.clone();
            start.scalar_offset = address.scalar_offset;
            if start != *address {
                continue;
            }
            assert_eq!(node.start.scalar_offset, expected, "page {index}");
            assert_eq!(
                node.end.scalar_offset - node.start.scalar_offset,
                node.text.chars().count() as u32
            );
            expected = node.end.scalar_offset;
            text.push_str(&node.text);
        }
    }
    text
}

fn node<'a>(snapshot: &'a NativeAccessibilitySnapshot, text: &str) -> &'a NativeAccessibilityNode {
    snapshot
        .nodes
        .iter()
        .find(|node| node.text.contains(text))
        .unwrap_or_else(|| panic!("{text}: {:?}", snapshot.nodes))
}

#[test]
fn issue_10643_long_paragraph_pages_join_to_the_original_exactly_once() {
    let original = long_text();
    let session = NativeDocumentSession::from_core(blank(&original));
    assert_eq!(session.document().page_count(), 3);
    let pages: Vec<_> = (0..3).map(|index| page(&session, index)).collect();
    for (index, snapshot) in pages.iter().enumerate() {
        assert_eq!(snapshot.nodes.len(), 1);
        let node = &snapshot.nodes[0];
        let fragment = node.page_fragment.as_ref().unwrap();
        assert_eq!(fragment.paragraph_length, 5_400);
        assert_eq!(fragment.continued_from_previous_page, index > 0);
        assert_eq!(fragment.continues_on_next_page, index < 2);
        assert!(node.text_complete && !node.page_bounds.is_empty());
        assert_eq!(node.key, "r0:s0:p0");
        assert!(snapshot.complete, "{:?}", snapshot.limitations);
    }
    assert_eq!(joined(&session, &pages[0].nodes[0].start), original);
    // 쪽 범위는 캐럿이 실제로 놓이는 쪽과 같은 경계를 쓴다.
    for snapshot in &pages[1..] {
        let caret = session
            .document()
            .native_caret_rect(&NativeTextPosition {
                scalar_offset: snapshot.nodes[0].start.scalar_offset + 1,
                ..snapshot.nodes[0].start.clone()
            })
            .unwrap();
        assert_eq!(Some(caret.page), snapshot.page);
    }
}

#[test]
fn issue_10643_document_snapshot_keeps_whole_paragraph_contract() {
    let session = NativeDocumentSession::from_core(blank(&long_text()));
    let snapshot = session
        .accessibility_snapshot(&NativeAccessibilityRequest::default(), None)
        .unwrap();
    assert_eq!(snapshot.nodes.len(), 1);
    assert_eq!(snapshot.nodes[0].end.scalar_offset, 5_400);
    let json = serde_json::to_value(&snapshot).unwrap();
    assert!(json.get("nextNodeOffset").is_none());
    assert!(json["nodes"][0].get("pageFragment").is_none());
}

#[test]
fn issue_10643_page_ranges_follow_reflow_after_an_edit() {
    let mut core = blank(&long_text());
    // 편집 전의 쪽 트리가 캐시에 남아 있어도 새 조판을 읽어야 한다.
    let before = core
        .page_text_ranges(1, &PageTextLimits::default())
        .unwrap()
        .nodes[0]
        .start
        .scalar_offset;
    let inserted = "새로 넣은 문장 😀 ".repeat(20);
    core.insert_text_native(0, 0, 0, &inserted).unwrap();
    let session = NativeDocumentSession::from_core(core);
    let start = page(&session, 1).nodes[0].start.clone();
    assert_ne!(start.scalar_offset, before);
    assert_eq!(
        joined(&session, &start),
        format!("{inserted}{}", long_text())
    );
}

#[test]
fn issue_10643_only_real_header_content_is_reported_as_omitted() {
    for text in ["", "짧은 본문"] {
        let session = NativeDocumentSession::from_core(blank(text));
        for request in [
            NativeAccessibilityRequest::default(),
            NativeAccessibilityRequest {
                page: Some(0),
                ..Default::default()
            },
        ] {
            let snapshot = session.accessibility_snapshot(&request, None).unwrap();
            assert!(snapshot.complete, "{:?}", snapshot.limitations);
            assert!(snapshot.limitations.is_empty());
        }
    }
    let mut core = blank("본문");
    core.create_header_footer_native(0, true, 0).unwrap();
    assert!(
        core.page_text_ranges(0, &PageTextLimits::default())
            .unwrap()
            .complete,
        "빈 머리말은 생략된 내용이 아니다"
    );
    core.insert_text_in_header_footer_native(0, true, 0, 0, 0, "머리말")
        .unwrap();
    let session = NativeDocumentSession::from_core(core);
    for request in [
        NativeAccessibilityRequest::default(),
        NativeAccessibilityRequest {
            page: Some(0),
            ..Default::default()
        },
    ] {
        let snapshot = session.accessibility_snapshot(&request, None).unwrap();
        assert_eq!(snapshot.limitations, [Limit::HeadersFooters]);
        assert!(!snapshot.complete && !snapshot.truncated);
    }
}

#[test]
fn issue_10643_form_page_keeps_both_cells_in_reading_order() {
    let session = form();
    let snapshot = page(&session, 0);
    let labels: Vec<_> = snapshot
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| node.text == "생년월일")
        .collect();
    assert_eq!(labels.len(), 2);
    assert_ne!(labels[0].1.key, labels[1].1.key);
    for (_, label) in &labels {
        assert_eq!(label.start.cell_path.len(), 2);
        let cell = label.cell_layout.unwrap();
        assert!(cell.row < cell.row_count && cell.column < cell.column_count);
        assert!(!label.page_bounds.is_empty());
    }
    let title = snapshot
        .nodes
        .iter()
        .position(|node| node.text.contains("육아기"))
        .unwrap();
    assert!(title < labels[0].0 && labels[0].0 < labels[1].0);
}

#[test]
fn issue_10643_node_limit_continues_without_repeating_or_skipping() {
    let session = form();
    let whole = page(&session, 0);
    for (max_nodes, max_text_bytes) in [(7, 64 * 1024), (1_000, 400)] {
        let mut request = NativeAccessibilityRequest {
            page: Some(0),
            include_cell_layout: true,
            max_nodes,
            max_text_bytes,
            ..Default::default()
        };
        let mut nodes = Vec::new();
        loop {
            let part = session.accessibility_snapshot(&request, None).unwrap();
            nodes.extend(part.nodes);
            let Some(next) = part.next_node_offset else {
                break;
            };
            assert!(part.truncated && next > request.node_offset);
            request.node_offset = next;
        }
        assert_eq!(nodes, whole.nodes);
    }
    let invalid = NativeAccessibilityRequest {
        node_offset: 1,
        ..Default::default()
    };
    assert!(session.accessibility_snapshot(&invalid, None).is_err());
}

#[test]
fn issue_10643_inline_objects_keep_text_offsets_separate_from_edit_offsets() {
    let mut core = blank("앞글😀뒷글");
    core.insert_footnote_native(0, 0, 3).unwrap();
    let session = NativeDocumentSession::from_core(core);
    let snapshot = page(&session, 0);
    let node = node(&snapshot, "앞글");
    assert_eq!(node.text, "앞글😀뒷글");
    assert_eq!((node.start.scalar_offset, node.end.scalar_offset), (0, 5));
    assert_eq!(node.page_fragment.as_ref().unwrap().inline_offsets, [3]);
}

#[test]
fn issue_10643_split_table_cells_join_and_repeated_headers_are_marked() {
    let mut core = blank("");
    core.create_table_ex_native(0, 0, 0, 91, 2, false, None, Some(&[2_000; 91]))
        .unwrap();
    let mut document = core.document().clone();
    let table = document.sections[0]
        .paragraphs
        .iter_mut()
        .flat_map(|paragraph| paragraph.controls.iter_mut())
        .find_map(|control| match control {
            rhwp::model::control::Control::Table(table) => Some(table),
            _ => None,
        })
        .unwrap();
    table.page_break = rhwp::model::table::TablePageBreak::CellBreak;
    table.repeat_header = true;
    for cell in table.cells.iter_mut().filter(|cell| cell.row == 0) {
        cell.is_header = true;
    }
    let mut expected = vec!["제목 가".to_owned(), "제목 나".to_owned()];
    expected.extend((0..90).flat_map(|row| [format!("항목 {row}"), format!("값 {row}")]));
    for (cell, text) in table.cells.iter_mut().zip(&expected) {
        cell.paragraphs[0].insert_text_at(0, text);
    }
    core.set_document(document);
    let session = NativeDocumentSession::from_core(core);
    let pages = session.document().page_count();
    assert!(pages > 1);
    let mut body = Vec::new();
    let mut repeated = 0;
    for index in 0..pages {
        for node in page(&session, index).nodes {
            if node.page_fragment.as_ref().unwrap().repeated_header {
                assert!(index > 0 && node.text.starts_with("제목"));
                repeated += 1;
            } else if !node.start.cell_path.is_empty() {
                body.push(node.text);
            }
        }
    }
    assert_eq!(body, expected);
    assert_eq!(repeated, (pages as usize - 1) * 2);
}

#[test]
fn caret_text_keeps_one_scalar_for_each_inline_object() {
    let mut core = blank("가😀나");
    core.create_table_ex_native(0, 0, 2, 1, 1, true, None, None)
        .unwrap();
    assert_eq!(
        core.caret_paragraph_text(0, 0, &[]).unwrap(),
        "가😀\u{FFFC}나"
    );
    let paragraph = &core.document().sections[0].paragraphs[0];
    let control = paragraph
        .controls
        .iter()
        .position(|control| matches!(control, rhwp::model::control::Control::Table(_)))
        .unwrap();
    core.insert_text_in_cell_native(0, 0, control, 0, 0, 0, "셀")
        .unwrap();
    assert_eq!(
        core.caret_paragraph_text(0, 0, &[(control, 0, 0)]).unwrap(),
        "셀"
    );
    assert!(core.caret_paragraph_text(0, 9, &[]).is_err());
    assert!(core.caret_paragraph_text(9, 0, &[]).is_err());
}
